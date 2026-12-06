// SPDX-License-Identifier: GPL-2.0-only
//! Capture and restore exact names only through an accepted session transition.
use super::*;
use crate::feature::part::{
    CapturedPartTransfer, CompletedPartTransfer, PartFeatureEvaluation, PartReplayCheckpoints,
};
use crate::history::{EvaluationScope, EvaluationTransition};

/// Opaque body capture; restoring it requires a matching committed candidate.
pub struct CapturedNamedSolid {
    document: DocumentGuid,
    source: EvaluationScope,
    body: CapturedBody,
}
enum CapturedBody {
    Prism(Box<CapturedPrism>),
    Derived(blend::CapturedBlendTopology),
}
struct CapturedPrism {
    snapshot: PrismProbeSnapshot,
    entries: Vec<(Vec<u8>, Option<PrismFaceRole>)>,
    subentities: Option<Vec<(Vec<u8>, subentities::BoundSubentity)>>,
    certification: Option<CertifiedPrismEvidence>,
}
impl NamedSolid {
    /// Capture exact entities before the source generation retires.
    /// Example: `body.capture_detached(&history, document)?` in a candidate capture.
    pub fn capture_detached(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<CapturedNamedSolid, String> {
        let body = match self {
            Self::Prism(body) => {
                CapturedBody::Prism(Box::new(CapturedPrism::capture(body, history, document)?))
            }
            Self::Derived(body) => CapturedBody::Derived(body.capture_detached(history, document)?),
        };
        Ok(CapturedNamedSolid {
            document,
            source: history.evaluation_scope(),
            body,
        })
    }
}
impl CapturedPrism {
    fn capture(
        body: &NamedPrismSnapshot,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<Self, String> {
        Ok(Self {
            snapshot: body.snapshot.clone(),
            entries: body.bindings.capture_entries(history, document)?,
            subentities: body
                .subentity_bindings
                .as_ref()
                .map(|bindings| bindings.capture_entries(history, document))
                .transpose()?,
            certification: body.certification.clone(),
        })
    }
    fn restore(
        self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<NamedPrismSnapshot, String> {
        let expected = self.entries.clone();
        let subentities = self
            .subentities
            .map(|entries| restore_subentities(entries, history, document))
            .transpose()?;
        let bindings = ExactReferenceBindings::from_entries(
            document,
            history.evaluation_scope(),
            self.entries,
        )?;
        for (key, role) in expected {
            let kind = crate::identity::ReferenceEnvelope::decode(&key)
                .map_err(|error| error.to_string())?
                .kind;
            if *bindings.bind(history, document, &key, kind)? != role {
                return Err(format!("prism name {key:?}: expected its captured role"));
            }
        }
        Ok(NamedPrismSnapshot {
            snapshot: self.snapshot,
            bindings,
            subentity_bindings: subentities,
            certification: self.certification,
        })
    }
}
fn restore_subentities(
    entries: Vec<(Vec<u8>, subentities::BoundSubentity)>,
    history: &DocumentEditHistory,
    document: DocumentGuid,
) -> Result<ExactReferenceBindings<subentities::BoundSubentity>, String> {
    let expected = entries.clone();
    let bindings =
        ExactReferenceBindings::from_entries(document, history.evaluation_scope(), entries)?;
    for (key, entity) in expected {
        let kind = crate::identity::ReferenceEnvelope::decode(&key)
            .map_err(|error| error.to_string())?
            .kind;
        if !bindings
            .bind(history, document, &key, kind)?
            .shape
            .is_same(&entity.shape)
        {
            return Err(format!(
                "prism subentity {key:?}: expected the captured entity"
            ));
        }
    }
    Ok(bindings)
}
impl NamedSolid {
    /// Rebind an unchanged body's reference scope to a newer generation of the same owning history (#4210).
    pub fn rebind_scope(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<Self, String> {
        match self {
            Self::Prism(body) => Ok(Self::Prism(Box::new(NamedPrismSnapshot {
                snapshot: body.snapshot.clone(),
                bindings: body.bindings.rebind_scope(history, document)?,
                subentity_bindings: body
                    .subentity_bindings
                    .as_ref()
                    .map(|bindings| bindings.rebind_scope(history, document))
                    .transpose()?,
                certification: body.certification.clone(),
            }))),
            Self::Derived(body) => {
                let mut rebound = (**body).clone();
                rebound.bindings = rebound.bindings.rebind_scope(history, document)?;
                Ok(Self::Derived(Box::new(rebound)))
            }
        }
    }
}

impl CapturedNamedSolid {
    fn restore_for_transition(
        self,
        transition: &EvaluationTransition,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<NamedSolid, String> {
        if !transition.matches(&self.source, history) {
            return Err("captured named solid: expected its accepted source transition".into());
        }
        self.restore(history, document)
    }
    fn restore(
        self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<NamedSolid, String> {
        if self.document != document {
            return Err(format!(
                "captured document {}: expected {document}",
                self.document
            ));
        }
        match self.body {
            CapturedBody::Prism(body) => Ok(NamedSolid::Prism(Box::new(
                body.restore(history, document)?,
            ))),
            CapturedBody::Derived(body) => Ok(NamedSolid::Derived(Box::new(
                body.restore(history, document)?,
            ))),
        }
    }
}
/// Complete exact named bodies after their owning history accepts the candidate.
/// Example: `complete_named_candidate(captured, document_id, &transition, &history, document)?`.
pub fn complete_named_candidate<Failure, H: crate::eval_source::PartHistoryOwner + ?Sized>(
    candidate: CapturedPartTransfer<PartFeatureEvaluation<CapturedNamedSolid, Failure>>,
    document_id: u64,
    transition: &EvaluationTransition,
    history: &H,
    document: DocumentGuid,
) -> Result<CompletedPartTransfer<PartFeatureEvaluation<NamedSolid, Failure>>, String> {
    candidate.complete(document_id, transition, history, |result, history| {
        result.try_map_owned_bodies(|_, body| {
            let scope = history.evaluation_scope();
            body.restore_for_transition(transition, &scope, document)
        })
    })
}
/// Restore named boundaries after their owning history accepts the candidate.
/// Example: `complete_named_checkpoints(captured, document_id, &transition, &history, document)?`.
pub fn complete_named_checkpoints<Failure, H: crate::eval_source::PartHistoryOwner + ?Sized>(
    candidate: CapturedPartTransfer<PartReplayCheckpoints<CapturedNamedSolid, Failure>>,
    document_id: u64,
    transition: &EvaluationTransition,
    history: &H,
    document: DocumentGuid,
) -> Result<CompletedPartTransfer<PartReplayCheckpoints<NamedSolid, Failure>>, String> {
    candidate.complete(document_id, transition, history, |result, history| {
        result.try_map_owned_bodies(|_, body| {
            let scope = history.evaluation_scope();
            body.restore_for_transition(transition, &scope, document)
        })
    })
}

/// Capture a fresh full replay for an exact candidate before its source history changes (#4122).
/// Example: `capture_full_named_candidate(id, history, &candidate, guid, policy)?`.
pub fn capture_full_named_candidate<
    H: crate::eval_source::PartHistoryOwner + ?Sized,
    S: crate::eval_source::PartEvalSource + ?Sized,
>(
    document_id: u64,
    history: &H,
    candidate: &S,
    document: DocumentGuid,
    policy: Option<PrismResolutionPolicy>,
) -> Result<
    CapturedPartTransfer<PartReplayCheckpoints<CapturedNamedSolid, EvaluationFailure>>,
    String,
> {
    let source = history.evaluation_scope();
    let part_candidate = candidate.to_part_eval_snapshot();
    with_full_named_replay(&part_candidate, document, policy, |replay, checkpoints| {
        let captured = checkpoints.try_map_bodies(|_, body| {
            let mut detached = body.capture_detached(replay, document)?;
            detached.source = source.clone();
            Ok::<_, String>(detached)
        })?;
        CapturedPartTransfer::capture_checkpoints(
            document_id,
            &source,
            &part_candidate,
            captured,
            history,
        )
    })
}

type PreparedPrismParts = (
    crate::history::PreparedValue<CapturedPrism>,
    (
        crate::identity::PreparedExactReferenceBindings<Option<PrismFaceRole>>,
        Option<
            crate::identity::PreparedExactReferenceBindings<subentities::BoundSubentity>,
        >,
    ),
);
type PreparedBlendParts = (
    crate::history::PreparedValue<blend::CapturedBlendTopology>,
    crate::identity::PreparedExactReferenceBindings<Shape>,
);
type PreparedSolidParts =
    crate::history::PreparedChoice<PreparedPrismParts, PreparedBlendParts>;

impl CapturedPrism {
    fn prepare(
        mut self,
        candidate: &crate::history::PreparedPrivateEdit<'_>,
        dependent: Option<&crate::history::PreparedDependentRefresh<'_>>,
        document: DocumentGuid,
    ) -> Result<PreparedPrismParts, String> {
        let entries = std::mem::take(&mut self.entries);
        let subentities = self.subentities.take();
        let bindings = prepare_index(candidate, dependent, document, entries)?;
        let subentities = subentities
            .map(|entries| prepare_index(candidate, dependent, document, entries))
            .transpose()?;
        Ok((
            crate::history::PreparedValue::new(candidate, self),
            (bindings, subentities),
        ))
    }
    fn assemble(
        self,
        bindings: ExactReferenceBindings<Option<PrismFaceRole>>,
        subentity_bindings: Option<ExactReferenceBindings<subentities::BoundSubentity>>,
    ) -> NamedPrismSnapshot {
        NamedPrismSnapshot {
            snapshot: self.snapshot,
            bindings,
            subentity_bindings,
            certification: self.certification,
        }
    }
}

pub(super) fn prepare_index<T>(
    candidate: &crate::history::PreparedPrivateEdit<'_>,
    dependent: Option<&crate::history::PreparedDependentRefresh<'_>>,
    document: DocumentGuid,
    entries: impl IntoIterator<Item = (Vec<u8>, T)>,
) -> Result<crate::identity::PreparedExactReferenceBindings<T>, String> {
    match dependent {
        Some(refresh) => crate::identity::PreparedExactReferenceBindings::for_dependent(
            refresh, document, entries,
        ),
        None => crate::identity::PreparedExactReferenceBindings::new(
            candidate, document, entries,
        ),
    }
}

fn prepare_solid(
    body: &NamedSolid,
    replay: &DocumentEditHistory,
    candidate: &crate::history::PreparedPrivateEdit<'_>,
    dependent: Option<&crate::history::PreparedDependentRefresh<'_>>,
    document: DocumentGuid,
) -> Result<PreparedSolidParts, String> {
    let capture = body.capture_detached(replay, document)?;
    match capture.body {
        CapturedBody::Prism(prism) => prism
            .prepare(candidate, dependent, document)
            .map(crate::history::PreparedChoice::First),
        CapturedBody::Derived(blend) => blend
            .prepare(candidate, dependent, document)
            .map(crate::history::PreparedChoice::Second),
    }
}

fn assemble_solid(
    parts: <PreparedSolidParts as crate::history::PreparedPublication>::Output,
) -> NamedSolid {
    use crate::history::PreparedChoice;
    match parts {
        PreparedChoice::First((prism, (bindings, subentities))) => {
            NamedSolid::Prism(Box::new(prism.assemble(bindings, subentities)))
        }
        PreparedChoice::Second((blend, bindings)) => {
            NamedSolid::Derived(Box::new(blend.assemble(bindings)))
        }
    }
}

/// Prepare exact named bodies and all feature boundaries before a candidate is published (#4122).
/// Example: `prepare_full_named_publication(&edit, document, policy)?`.
pub fn prepare_full_named_publication(
    candidate: &crate::history::PreparedPrivateEdit<'_>,
    document: DocumentGuid,
    policy: Option<PrismResolutionPolicy>,
) -> Result<
    impl crate::history::PreparedPublication<
        Output = PartReplayCheckpoints<NamedSolid, EvaluationFailure>,
    > + use<>,
    String,
> {
    let snap = candidate.candidate_part_snapshot();
    prepare_full_named_for_snapshot(candidate, &snap, None, document, policy)
}

/// Prepare a linked part replay under its own unchanged history (#4122).
/// Example: `prepare_dependent_named_publication(&edit, &dependent, document, policy)?`.
pub fn prepare_dependent_named_publication(
    candidate: &crate::history::PreparedPrivateEdit<'_>,
    dependent: &crate::history::PreparedDependentRefresh<'_>,
    document: DocumentGuid,
    policy: Option<PrismResolutionPolicy>,
) -> Result<
    impl crate::history::PreparedPublication<
        Output = PartReplayCheckpoints<NamedSolid, EvaluationFailure>,
    > + use<>,
    String,
> {
    let snap = dependent.candidate_part_snapshot();
    prepare_full_named_for_snapshot(candidate, &snap, Some(dependent), document, policy)
}

fn prepare_full_named_for_snapshot(
    candidate: &crate::history::PreparedPrivateEdit<'_>,
    snapshot: &crate::history::DocumentSnapshot,
    dependent: Option<&crate::history::PreparedDependentRefresh<'_>>,
    document: DocumentGuid,
    policy: Option<PrismResolutionPolicy>,
) -> Result<
    impl crate::history::PreparedPublication<
        Output = PartReplayCheckpoints<NamedSolid, EvaluationFailure>,
    > + use<>,
    String,
> {
    let prepared = with_full_named_replay(snapshot, document, policy, |replay, checkpoints| {
        checkpoints
            .try_map_bodies(|_, body| prepare_solid(body, replay, candidate, dependent, document))
    })?;
    Ok(crate::history::PreparedMapped::new(
        prepared,
        |parts: PartReplayCheckpoints<
            <PreparedSolidParts as crate::history::PreparedPublication>::Output,
            EvaluationFailure,
        >,
         _| {
            let result = parts.try_map_owned_bodies(|_, body| {
                Ok::<_, std::convert::Infallible>(assemble_solid(body))
            });
            match result {
                Ok(value) => value,
                Err(never) => match never {},
            }
        },
    ))
}

/// Validate a full named replay without changing the source history (#309).
/// Example: `validate_full_named_snapshot(&candidate, document, policy)?`.
pub fn validate_full_named_snapshot<S: crate::eval_source::PartEvalSource + ?Sized>(
    snapshot: &S,
    document: DocumentGuid,
    policy: Option<PrismResolutionPolicy>,
) -> Result<(), String> {
    let snap = snapshot.to_part_eval_snapshot();
    with_full_named_replay(&snap, document, policy, |history, checkpoints| {
        checkpoints
            .try_map_bodies(|_, body| body.capture_detached(history, document))
            .map(|_| ())
    })
}

fn with_full_named_replay<T>(
    snapshot: &crate::history::DocumentSnapshot,
    document: DocumentGuid,
    policy: Option<PrismResolutionPolicy>,
    capture: impl FnOnce(
        &DocumentEditHistory,
        &PartReplayCheckpoints<NamedSolid, EvaluationFailure>,
    ) -> Result<T, String>,
) -> Result<T, String> {
    use crate::feature::FeatureEvaluationStatus;
    let replay = crate::history::SnapshotReplay::new(snapshot)
        .map_err(|error| error.to_string())?;
    let mut evaluator =
        CertifiedNamedSolidEvaluator::with_optional_policy(replay.history(), document, policy);
    let checkpoints = replay
        .history()
        .snapshot()
        .evaluate_part_with_checkpoints(&mut evaluator)
        .map_err(|error| error.to_string())?;
    for record in checkpoints.result().health() {
        if !matches!(
            record.status,
            FeatureEvaluationStatus::Healthy | FeatureEvaluationStatus::Suppressed
        ) {
            return Err(format!(
                "model-state candidate feature {:?} health {:?}: expected a healthy or suppressed replay",
                record.feature, record.status
            ));
        }
    }
    capture(replay.history(), &checkpoints)
}
